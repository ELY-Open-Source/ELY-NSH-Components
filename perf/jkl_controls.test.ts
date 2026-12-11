import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1403 JklControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1403" } });
  await measure(app, "1403 JklControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1403 JKLCONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
