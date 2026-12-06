-- #1698: a quoted name matches only a definition of its own case; an unquoted one any case.
CREATE TYPE "Leaf" AS ENUM ('GREEN', 'BLACK');
CREATE TYPE "Steeping" AS ENUM ('HOT', 'COLD');
CREATE TABLE Tisanes (id integer);

CREATE TABLE "Caddy" (
  "id" integer,
  "leaf" "Leaf" NOT NULL,
-- ^ d: none
--        ^ d: steep/case.sql:2
  "steeping" "Steeping" NOT NULL
);

INSERT INTO "Caddy" (
  "id",
  "steeping"
-- ^ d: none; want steep/case.sql:11 (#1713)
) VALUES (1, 'HOT');

SELECT "ID", "Id", "id" FROM "Caddy";
--      ^ d: none
--            ^ d: none
--                  ^ d: steep/case.sql:7
SELECT id FROM tisanes;
--             ^ d: steep/case.sql:4
SELECT 'GREEN'::leaf;
--              ^ d: steep/case.sql:2
CREATE TABLE "Ewer" ("Glaze" integer);
SELECT glaze FROM "Ewer";
--     ^ d: steep/case.sql:28
