import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0125 FormWizard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0125" } });
  await measure(app, "0125 FormWizard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0125 FORMWIZARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
