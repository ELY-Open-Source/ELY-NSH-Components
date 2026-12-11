import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0574 TaxResidencyForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0574" } });
  await measure(app, "0574 TaxResidencyForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0574 TAXRESIDENCYFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
