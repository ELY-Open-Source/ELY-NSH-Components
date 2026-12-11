import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1404 MulticamAngles: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1404" } });
  await measure(app, "1404 MulticamAngles mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1404 MULTICAMANGLES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
