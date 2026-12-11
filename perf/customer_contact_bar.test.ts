import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0789 CustomerContactBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0789" } });
  await measure(app, "0789 CustomerContactBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0789 CUSTOMERCONTACTBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
