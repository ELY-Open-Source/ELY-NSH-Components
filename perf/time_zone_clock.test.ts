import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1833 TimeZoneClock: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1833" } });
  await measure(app, "1833 TimeZoneClock mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1833 TIMEZONECLOCK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
