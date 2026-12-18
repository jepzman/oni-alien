psql -f lab/ch12b.sql
echo '--- as reporting_ro:'
psql -U reporting_ro -Atc "select name||' = '||setting||coalesce(unit,'') from pg_settings where name in ('work_mem','statement_timeout','idle_in_transaction_session_timeout') order by 1"
psql -c "DROP ROLE reporting_ro" 
