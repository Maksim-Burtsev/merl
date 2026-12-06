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
CREATE TABLE brass."Trivet" (x integer);
CREATE TABLE copper."trivet" (x integer);
SELECT * FROM brass."trivet", brass."Trivet";
--                   ^ d: none
--                                   ^ d: steep/case.sql:31
ALTER TABLE kiln RENAME TO "Cosy";
SELECT * FROM "cosy", "Cosy";
--             ^ d: none
--                     ^ d: steep/case.sql:36
CREATE TABLE `Crock` (id integer);
SELECT * FROM "Crock", "crock";
--             ^ d: steep/case.sql:40
--                      ^ d: none
SELECT * FROM "tisanes", "Tisanes";
--             ^ d: steep/case.sql:4
--                        ^ d: none
CREATE TABLE "Sire" ("ID" integer);
CREATE TABLE "Foal" ("id" integer) INHERITS ("Sire");
SELECT "ID" FROM "Foal";
--      ^ d: steep/case.sql:47
WITH steeper AS (SELECT 1 AS x) SELECT x FROM "Steeper", "steeper";
--                                             ^ d: none
--                                                        ^ d: steep/case.sql:51
CREATE TYPE "Gaiwan" AS ENUM ('CLAY');
CREATE TABLE "Salver" ("gaiwan" integer);
SELECT "Gaiwan", "gaiwan" FROM "Salver";
--      ^ d: none
--                ^ d: steep/case.sql:55
