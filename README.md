# rustgeek-api

A REST API built with [RustGeek](https://github.com/brothergiez/rustgeek).

```bash
geek serve              
curl http://127.0.0.1:3000/health
curl http://127.0.0.1:3000/health/live
curl http://127.0.0.1:3000/health/ready
curl http://127.0.0.1:3000/metrics
open http://127.0.0.1:3000/docs
open http://127.0.0.1:3000/graphql
```

Set `DATABASE_URL` and `JWT_SECRET` in `.env`, then apply migrations:

```bash
geek migrate

geek seed

curl -X POST http://127.0.0.1:3000/auth/register \
  -H 'content-type: application/json' \
  -d '{"email":"ana@example.com","password":"a-long-password"}'

curl -X POST http://127.0.0.1:3000/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"ana@example.com","password":"a-long-password"}'

curl http://127.0.0.1:3000/users/me \
  -H "authorization: Bearer $ACCESS_TOKEN"
# Listing, creating, and deleting other users requires the admin account from `geek seed`.

curl -X POST http://127.0.0.1:3000/auth/login \
  -H 'content-type: application/json' \
  -d '{"email":"admin@example.com","password":"a-long-password"}'

curl 'http://127.0.0.1:3000/users?limit=20' \
  -H "authorization: Bearer $ADMIN_ACCESS_TOKEN"

curl -X DELETE http://127.0.0.1:3000/users/$USER_ID \
  -H "authorization: Bearer $ADMIN_ACCESS_TOKEN"

curl -X POST http://127.0.0.1:3000/auth/refresh \
  -H 'content-type: application/json' \
  -d "{\"refresh_token\":\"$REFRESH_TOKEN\"}"

curl -X POST http://127.0.0.1:3000/auth/logout \
  -H 'content-type: application/json' \
  -d "{\"refresh_token\":\"$REFRESH_TOKEN\"}"

# The same accounts are available over GraphQL.
curl http://127.0.0.1:3000/graphql \
  -H 'content-type: application/json' \
  -d '{"query":"{ health { status database } }"}'

curl http://127.0.0.1:3000/graphql \
  -H 'content-type: application/json' \
  -d '{"query":"mutation { login(input: { email: \"ana@example.com\", password: \"a-long-password\" }) { accessToken } }"}'

curl http://127.0.0.1:3000/graphql \
  -H 'content-type: application/json' \
  -H "authorization: Bearer $ACCESS_TOKEN" \
  -d '{"query":"{ me { id email role } }"}'
```

## Layout

| Path | Contents |
|---|---|
| `src/app.rs` | Builds the application: middleware and documentation |
| `src/routes.rs` | Registers the controllers |
| `src/controllers/` | HTTP handlers |
| `src/graphql/` | GraphQL queries, mutations and a subscription sample |
| `src/services/` | Business logic, resolved through dependency injection |
| `src/repositories/` | Data access |
| `src/models/` | Domain types |
| `src/requests/` | Request payloads and their validation rules |
| `src/middleware/` | Middleware |
| `src/config/` | Typed configuration sections |
| `migrations/` | SQL migrations |
| `seeds/` | SQL seeds |
| `tests/` | Tests that run the application in process |

## Commands

```bash
geek make:controller UserController
geek make:service UserService
geek make:model User
geek make:middleware AuthMiddleware
geek make:migration create_users
geek make:job SendWelcome
geek queue:work
geek migrate            # needs DATABASE_URL
geek seed
geek routes
geek openapi:generate
geek test
```
