import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1685 RegenLevel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1685" } });
  await measure(app, "1685 RegenLevel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1685 REGENLEVEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
