local job = vim.json.decode(io.open(arg[1]):read('a'))
local out = io.open(job.out, 'w')
vim.o.swapfile = false
local quiet = not job.quiescent
local env = {}
for _, kv in ipairs(job.env) do
  env[kv[1]] = kv[2]
end
local capabilities = vim.lsp.protocol.make_client_capabilities()
capabilities.experimental = { serverStatusNotification = job.quiescent }
local config = {
  name = 'lsp-bench',
  cmd = job.cmd,
  cmd_env = env,
  root_dir = job.top,
  init_options = job.options,
  settings = type(job.settings) == 'table' and job.settings or nil,
  capabilities = capabilities,
  handlers = {
    ['experimental/serverStatus'] = function(_, status)
      if status.quiescent then
        quiet = true
      end
    end,
  },
}
local begun = vim.uv.hrtime()
local function us(since)
  return math.floor((vim.uv.hrtime() - since) / 1000)
end
for _, c in ipairs(job.cursors) do
  vim.cmd.edit(vim.fn.fnameescape(job.top .. '/' .. c[1]))
  local buf = vim.api.nvim_get_current_buf()
  local client = vim.lsp.get_client_by_id(vim.lsp.start(config, { bufnr = buf }))
  local function ask()
    local start = vim.uv.hrtime()
    vim.wait(180000, function()
      return client.initialized and quiet
    end, 10)
    vim.api.nvim_win_set_cursor(0, { c[2] + 1, c[3] })
    local params = vim.lsp.util.make_position_params(0, client.offset_encoding)
    local reply = client:request_sync('textDocument/definition', params, 180000, buf)
    return us(start), reply and reply.result or vim.NIL
  end
  local first, result = ask()
  local again = ask()
  out:write(vim.json.encode({
    file = c[1],
    line = c[2],
    col = c[3],
    first_us = first,
    again_us = again,
    encoding = client.offset_encoding,
    result = result,
    since_start_us = us(begun),
  }) .. '\n')
  out:flush()
end
out:close()
for _, client in ipairs(vim.lsp.get_clients()) do
  client:stop()
end
vim.wait(2000, function()
  return #vim.lsp.get_clients() == 0
end, 20)
