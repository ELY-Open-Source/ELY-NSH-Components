import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0773 HosCompliance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0773" } });
  await measure(app, "0773 HosCompliance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0773 HOSCOMPLIANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
