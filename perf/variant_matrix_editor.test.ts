import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0688 VariantMatrixEditor: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0688" } });
  await measure(app, "0688 VariantMatrixEditor mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0688 VARIANTMATRIXEDITOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
