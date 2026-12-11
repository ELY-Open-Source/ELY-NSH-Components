import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2192 SetpointInput: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2192" } });
  await measure(app, "2192 SetpointInput mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2192 SETPOINTINPUT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
