# Queries for the users table.

query find_user = `select id, name from users where id = 1;`;

query active_users = `
  select name
  from users
  where active = 1
  order by name;
`;
