import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1010 TuitionInvoice: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1010" } });
  await measure(app, "1010 TuitionInvoice mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1010 TUITIONINVOICE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
