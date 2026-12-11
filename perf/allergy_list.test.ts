import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0824 AllergyList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0824" } });
  await measure(app, "0824 AllergyList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0824 ALLERGYLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
