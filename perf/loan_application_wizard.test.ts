import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0553 LoanApplicationWizard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0553" } });
  await measure(app, "0553 LoanApplicationWizard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0553 LOANAPPLICATIONWIZARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
