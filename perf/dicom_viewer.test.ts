import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0880 DicomViewer: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0880" } });
  await measure(app, "0880 DicomViewer mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0880 DICOMVIEWER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
