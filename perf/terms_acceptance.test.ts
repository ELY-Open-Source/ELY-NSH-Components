import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0576 TermsAcceptance: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0576" } });
  await measure(app, "0576 TermsAcceptance mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0576 TERMSACCEPTANCE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
