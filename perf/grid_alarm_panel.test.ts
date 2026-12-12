import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2317 GridAlarmPanel: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2317" } });
  await measure(app, "2317 GridAlarmPanel theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
