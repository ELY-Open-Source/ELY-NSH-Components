import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0911 InsuranceCoverageCheck: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0911" } });
  await measure(app, "0911 InsuranceCoverageCheck mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0911 INSURANCECOVERAGECHECK");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
