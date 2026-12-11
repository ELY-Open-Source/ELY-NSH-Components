import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0252 PdfViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0252" } });
  await measure(app, "0252 PdfViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0252 PDFVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
