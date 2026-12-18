-- The sample shop's catalogue, as in Books 1 and 2.
INSERT INTO products (barcode, name, price_centavos, vat, discountable) VALUES
    ('4801000000016', 'Cappuccino 12 oz', 15000, 'V', true),
    ('4801000000023', 'Iced coffee 16 oz', 16500, 'V', true),
    ('4801000000030', 'Ensaymada, ube', 8500, 'V', true),
    ('4801000000047', 'Pandesal, 10 pcs', 5000, 'V', true),
    ('4802000000051', 'Lakatan bananas, kg', 12000, 'E', true),
    ('4801000000061', 'Ground coffee 250 g', 39500, 'V', false);
