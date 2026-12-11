import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0318 DotMatrixDisplay: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0318" } });
  await measure(app, "0318 DotMatrixDisplay mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0318 DOTMATRIXDISPLAY");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
