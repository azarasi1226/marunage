-- 承認待ちと、これから仕分けるファイルを、年ごとに分ける
ALTER TABLE change_sets ADD COLUMN year INTEGER NOT NULL DEFAULT 0; -- 日付の決まっていない下書きを、どの年の分とするか
ALTER TABLE sources ADD COLUMN year INTEGER NOT NULL DEFAULT 0; -- どの年に取り込むか
-- 今あるものは、件数の多い年にする
UPDATE change_sets SET year = ifnull(
  (SELECT CAST(substr(d.date, 1, 4) AS INTEGER) FROM drafts d WHERE d.change_set_id = change_sets.id AND d.date IS NOT NULL
    GROUP BY 1 ORDER BY count(*) DESC, 1 DESC LIMIT 1), CAST(substr(created_at, 1, 4) AS INTEGER));
UPDATE sources SET year = ifnull(
  (SELECT CAST(substr(i.date, 1, 4) AS INTEGER) FROM source_items i WHERE i.source_id = sources.id AND i.date IS NOT NULL
    GROUP BY 1 ORDER BY count(*) DESC, 1 DESC LIMIT 1), CAST(substr(imported_at, 1, 4) AS INTEGER));
