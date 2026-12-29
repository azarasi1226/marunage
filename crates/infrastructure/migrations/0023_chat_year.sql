-- チャットを年ごとに分ける
ALTER TABLE chats ADD COLUMN year INTEGER NOT NULL DEFAULT 0; -- どの年のチャットか
-- 今あるものは、出した下書きの年にする。なければ、始めた日の年
UPDATE chats SET year = ifnull(
  (SELECT s.year FROM chat_messages m JOIN change_sets s ON s.id = m.change_set_id WHERE m.chat_id = chats.id
    GROUP BY 1 ORDER BY count(*) DESC, 1 DESC LIMIT 1), CAST(strftime('%Y', created_at, 'localtime') AS INTEGER));
