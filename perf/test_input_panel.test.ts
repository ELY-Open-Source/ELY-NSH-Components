import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2619 TestInputPanel: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2619" } });
  await measure(app, "2619 TestInputPanel mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2619 TESTINPUTPANEL");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
