import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2283 BoilerPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2283" } });
  await measure(app, "2283 BoilerPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2283 BOILERPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
