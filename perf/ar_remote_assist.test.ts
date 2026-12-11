import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2222 ArRemoteAssist: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2222" } });
  await measure(app, "2222 ArRemoteAssist mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2222 ARREMOTEASSIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
