# Worker Notifications

A private Cloudflare Worker for turning queue events into durable, scoped in-app notifications and optional email notifications. It is designed for the `manager-contact`, `manager-subscribe`, and `worker-mailer` services.

The Worker exposes no public hostname. Managers access its read and mark-as-read API through Cloudflare service bindings. Only queue messages can create notifications.

## Event format

Publish a JSON envelope to the `notifications` queue:

```json
{
  "id": "contact_reply_sent_delivery_id",
  "type": "notification",
  "version": 1,
  "payload": {
    "scope": "contact",
    "kind": "contact_reply_sent",
    "title": "Reply delivered",
    "body": "A reply was successfully delivered.",
    "href": "/contacts/123",
    "email_notification": true
  }
}
```

`id` is an idempotency key containing only letters, numbers, dashes, and underscores. Replayed events do not create duplicate D1 records. `scope` must be `contact` or `subscribe`. Links must be same-site relative paths beginning with one slash. Email notifications are sent only when `email_notification` is true and the `NOTIFICATION_EMAIL_TO` secret is configured. The destination is never included in queue events. Email links use `CONTACT_MANAGER_URL` and `SUBSCRIBE_MANAGER_URL` to open the relevant app behind Cloudflare Access.

Queue delivery is at least once. The D1 event key prevents duplicate in-app records. Email provider acceptance is recorded in `email_status`; a process interruption after provider acceptance but before the status update can cause a retried email to be sent again.

## Internal API

Manager Workers use a service binding and pass `X-Notification-Scope: contact` or `subscribe`:

- `GET /internal/v1/notifications?limit=20` lists recent notifications and the unread count.
- `GET /internal/v1/notifications/{id}` returns one scoped notification.
- `PATCH /internal/v1/notifications/{id}` marks it read.
- `POST /internal/v1/notifications/read-all` marks all notifications in the scope read.

The Worker validates the scope on every request. D1 queries always constrain by scope. Do not publish an external route or enable `workers_dev` for this service.

## Cloudflare setup

Create the D1 database and both queues before deploying:

```sh
npx wrangler@4 d1 create notifications
npx wrangler@4 queues create notifications
npx wrangler@4 queues create notifications-dead-letter
```

Put the returned D1 UUID in `wrangler.toml` as `database_id`. Configure the managers' Cloudflare service bindings to the Worker name `worker-notifications` and configure the mailer with a producer binding for the `notifications` queue.

Set the optional administrator notification destination as a Cloudflare Worker secret:

```sh
npx wrangler@4 secret put NOTIFICATION_EMAIL_TO
```

Then deploy with `make deploy`. The deploy script applies remote D1 migrations before deployment. Do not put the destination address in tracked configuration or logs.

## Local development

```sh
rustup target add wasm32-unknown-unknown
cargo install --locked --version 0.9.0 worker-build
npx wrangler@4 queues create notifications
npx wrangler@4 queues create notifications-dead-letter
make dev
```

Local queue delivery is not emulated by Wrangler. For end-to-end queue testing, use a non-production Cloudflare environment and send a sample envelope with the Wrangler queue send command.

## Health endpoints

- `/health` and `/health/ping` return the Worker health status.
- `/health/version` returns the Cargo package version.

## Development targets

Run `make help` to list the standard validation, formatting, lint, build, deploy, migration, development, preview, dependency, version, clean, and release targets.

## License

This project is licensed under GPL-3.0-only. See [LICENSE.txt](LICENSE.txt).
