import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2262 AlarmBanner: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2262" } });
  await measure(app, "2262 AlarmBanner mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2262 ALARMBANNER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
