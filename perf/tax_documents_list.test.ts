import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0463 TaxDocumentsList: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0463" } });
  await measure(app, "0463 TaxDocumentsList theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
