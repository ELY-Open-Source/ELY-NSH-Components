import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2293 SoftSensor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2293" } });
  await measure(app, "2293 SoftSensor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2293 SOFTSENSOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
