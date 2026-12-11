import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0389 TradeBlotter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0389" } });
  await measure(app, "0389 TradeBlotter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0389 TRADEBLOTTER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
