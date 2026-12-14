1/ Declare the action once.

```ts title=ship.ts highlight=2
export const ship = orders.action({
  name: "ship",
  input: Schema.Struct({ id: Schema.String }),
})
```

2/ Rate limits are one line.

```ts title=billing.ts
export const charge = billing.action({
  rateLimit: { per: "ip", max: 5, windowMs: 60_000 },
})
```

3/ Run it.

```sh
bunx @brickkit/cli dev
```
