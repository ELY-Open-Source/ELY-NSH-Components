import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2186 TankLevel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2186" } });
  await measure(app, "2186 TankLevel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2186 TANKLEVEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
