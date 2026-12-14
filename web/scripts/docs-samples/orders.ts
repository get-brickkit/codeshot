export const ship = orders.action({
  name: "ship",
  input: Schema.Struct({ id: Schema.String }),
  execute: function* ({ input, ctx }) {
    const [order] = yield* ctx.db.select().from(table)
      .where(eq(table.id, input.id));
    if (order?.status === "shipped")
      return yield* new AlreadyShipped({ message: "Already shipped" });
    return { status: "shipped" };
  },
});
