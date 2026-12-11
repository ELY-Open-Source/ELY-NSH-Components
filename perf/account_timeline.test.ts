import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1154 AccountTimeline: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1154" } });
  await measure(app, "1154 AccountTimeline mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1154 ACCOUNTTIMELINE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
