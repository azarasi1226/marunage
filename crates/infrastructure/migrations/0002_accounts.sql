-- 青色申告決算書にある標準の勘定科目
INSERT INTO accounts (system_code, name, kind, sort_order) VALUES
  (NULL, '現金', 'asset', 10), (NULL, '普通預金', 'asset', 20), (NULL, '定期預金', 'asset', 30),
  (NULL, '売掛金', 'asset', 40), (NULL, '前払金', 'asset', 50), (NULL, '車両運搬具', 'asset', 60),
  (NULL, '工具器具備品', 'asset', 70), ('owner_draw', '事業主貸', 'asset', 90),
  (NULL, '買掛金', 'liability', 110), (NULL, '未払金', 'liability', 120), (NULL, '借入金', 'liability', 130),
  (NULL, '前受金', 'liability', 140), (NULL, '預り金', 'liability', 150),
  ('owner_loan', '事業主借', 'equity', 210), ('capital', '元入金', 'equity', 220),
  (NULL, '売上', 'revenue', 310), (NULL, '雑収入', 'revenue', 320),
  (NULL, '仕入', 'expense', 410), (NULL, '租税公課', 'expense', 420), (NULL, '荷造運賃', 'expense', 430),
  (NULL, '水道光熱費', 'expense', 440), (NULL, '旅費交通費', 'expense', 450), (NULL, '通信費', 'expense', 460),
  (NULL, '広告宣伝費', 'expense', 470), (NULL, '接待交際費', 'expense', 480), (NULL, '損害保険料', 'expense', 490),
  (NULL, '修繕費', 'expense', 500), (NULL, '消耗品費', 'expense', 510), (NULL, '減価償却費', 'expense', 520),
  (NULL, '福利厚生費', 'expense', 530), (NULL, '給料賃金', 'expense', 540), (NULL, '外注工賃', 'expense', 550),
  (NULL, '利子割引料', 'expense', 560), (NULL, '地代家賃', 'expense', 570), (NULL, '貸倒金', 'expense', 580),
  (NULL, '諸会費', 'expense', 590), (NULL, '雑費', 'expense', 600);
