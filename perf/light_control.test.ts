import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1501 LightControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1501" } });
  await measure(app, "1501 LightControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1501 LIGHTCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
