import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0457 FundTransferForm: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0457" } });
  await measure(app, "0457 FundTransferForm mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0457 FUNDTRANSFERFORM");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
