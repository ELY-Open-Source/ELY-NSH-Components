import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1509 SmartPlug: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1509" } });
  await measure(app, "1509 SmartPlug mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1509 SMARTPLUG");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
