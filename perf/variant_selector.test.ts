import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0593 VariantSelector: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0593" } });
  await measure(app, "0593 VariantSelector mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0593 VARIANTSELECTOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
