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
local function configured(section)
  local value = section and job.settings
  for key in (section or ''):gmatch('[^.]+') do
    if type(value) ~= 'table' then
      return vim.NIL
    end
    value = value[key]
  end
  return value == nil and vim.NIL or value
end
local config = {
  name = 'lsp-bench',
  cmd = job.cmd,
  cmd_env = env,
  root_dir = job.top,
  init_options = job.options,
  capabilities = capabilities,
  handlers = {
    ['workspace/configuration'] = function(_, params)
      return vim.tbl_map(function(item)
        return configured(item.section)
      end, params.items)
    end,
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
local function pause()
  vim.wait(job.pause_ms, function()
    return false
  end)
end
local function started()
  local client = vim.lsp.get_client_by_id(vim.lsp.start(config, { attach = false }))
  vim.wait(180000, function()
    return client.initialized
  end, 10)
  return client
end
local client = started()
local function open(c)
  if client:is_stopped() then
    client = started()
  end
  local path = job.top .. '/' .. c[1]
  if vim.api.nvim_buf_get_name(0) ~= path then
    vim.cmd.edit(vim.fn.fnameescape(path))
  end
  local buf = vim.api.nvim_get_current_buf()
  vim.lsp.buf_attach_client(buf, client.id)
  return function()
    local start = vim.uv.hrtime()
    vim.wait(180000, function()
      return quiet
    end, 10)
    vim.api.nvim_win_set_cursor(0, { c[2] + 1, c[3] })
    local params = vim.lsp.util.make_position_params(0, client.offset_encoding)
    local reply = client:request_sync('textDocument/definition', params, 180000, buf)
    local took = us(start)
    local result = reply and reply.result or vim.NIL
    return took, result, us(begun), reply and not reply.err and (result == vim.NIL or vim.tbl_isempty(result))
  end
end
local function write(c, row)
  row.file, row.line, row.col = c[1], c[2], c[3]
  row.encoding = client.offset_encoding
  out:write(vim.json.encode(row) .. '\n')
  out:flush()
end
local unanswered = {}
for _, c in ipairs(job.cursors) do
  pause()
  local ask = open(c)
  local first, result, since, nothing = ask()
  pause()
  write(c, { first_us = first, again_us = ask(), result = result, since_start_us = since })
  if nothing then
    table.insert(unanswered, c)
  end
end
for _, c in ipairs(unanswered) do
  pause()
  local ask = open(c)
  local _, result, since = ask()
  write(c, { late = true, result = result, since_start_us = since })
end
out:close()
for _, client in ipairs(vim.lsp.get_clients()) do
  client:stop()
end
vim.wait(2000, function()
  return #vim.lsp.get_clients() == 0
end, 20)
