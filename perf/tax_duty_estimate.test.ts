import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0645 TaxDutyEstimate: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0645" } });
  await measure(app, "0645 TaxDutyEstimate mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0645 TAXDUTYESTIMATE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
