import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2416 DocumentUploadGov: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2416" } });
  await measure(app, "2416 DocumentUploadGov mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2416 DOCUMENTUPLOADGOV");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
