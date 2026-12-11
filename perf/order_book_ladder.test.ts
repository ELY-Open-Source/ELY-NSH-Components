import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0365 OrderBookLadder: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0365" } });
  await measure(app, "0365 OrderBookLadder mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0365 ORDERBOOKLADDER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
