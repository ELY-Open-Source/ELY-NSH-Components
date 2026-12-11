import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0245 FileUpload: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0245" } });
  await measure(app, "0245 FileUpload mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0245 FILEUPLOAD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
