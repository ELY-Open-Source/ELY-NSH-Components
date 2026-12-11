import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1508 CurtainControl: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1508" } });
  await measure(app, "1508 CurtainControl mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1508 CURTAINCONTROL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
