import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2146 SpectatorControls: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2146" } });
  await measure(app, "2146 SpectatorControls mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2146 SPECTATORCONTROLS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
