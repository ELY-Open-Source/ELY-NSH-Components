import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0774 DetentionTimer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0774" } });
  await measure(app, "0774 DetentionTimer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0774 DETENTIONTIMER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
