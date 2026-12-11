import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0464 BeneficiaryForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0464" } });
  await measure(app, "0464 BeneficiaryForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0464 BENEFICIARYFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
