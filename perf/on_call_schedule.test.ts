import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1208 OnCallSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1208" } });
  await measure(app, "1208 OnCallSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1208 ONCALLSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
