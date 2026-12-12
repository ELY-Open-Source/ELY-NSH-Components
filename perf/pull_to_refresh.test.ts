import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0293 PullToRefresh: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0293" } });
  await measure(app, "0293 PullToRefresh theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
