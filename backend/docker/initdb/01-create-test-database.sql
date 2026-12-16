-- Dev database is created via POSTGRES_DB. Create the test database for integration tests.
SELECT 'CREATE DATABASE f_tool_test'
WHERE NOT EXISTS (SELECT FROM pg_database WHERE datname = 'f_tool_test')\gexec