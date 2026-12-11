import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0953 LivePoll: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0953" } });
  await measure(app, "0953 LivePoll mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0953 LIVEPOLL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
