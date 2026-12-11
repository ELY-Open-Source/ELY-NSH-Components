import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0552 LoanOfferCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0552" } });
  await measure(app, "0552 LoanOfferCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0552 LOANOFFERCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
