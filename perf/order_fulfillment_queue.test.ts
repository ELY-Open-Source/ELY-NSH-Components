import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0691 OrderFulfillmentQueue: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0691" } });
  await measure(app, "0691 OrderFulfillmentQueue mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0691 ORDERFULFILLMENTQUEUE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
