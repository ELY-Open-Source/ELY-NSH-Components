import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0318 DotMatrixDisplay: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0318" } });
  await measure(app, "0318 DotMatrixDisplay theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
