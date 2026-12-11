import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1969 FontSizeControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1969" } });
  await measure(app, "1969 FontSizeControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1969 FONTSIZECONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
