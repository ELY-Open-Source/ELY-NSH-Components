import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1564 TariffSchedule: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1564" } });
  await measure(app, "1564 TariffSchedule mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1564 TARIFFSCHEDULE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
