import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0898 PrescriptionView: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0898" } });
  await measure(app, "0898 PrescriptionView theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
