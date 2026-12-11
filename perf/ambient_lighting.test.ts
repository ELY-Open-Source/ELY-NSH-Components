import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1669 AmbientLighting: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1669" } });
  await measure(app, "1669 AmbientLighting mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1669 AMBIENTLIGHTING");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
