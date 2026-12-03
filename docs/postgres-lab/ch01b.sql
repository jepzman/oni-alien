VACUUM seats_demo;
SELECT lp, lp_flags, t_xmin, t_xmax FROM heap_page_items(get_raw_page('seats_demo', 0));
