import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1445 ShutterButton: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1445" } });
  await measure(app, "1445 ShutterButton mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1445 SHUTTERBUTTON");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
