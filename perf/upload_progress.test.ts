import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0249 UploadProgress: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0249" } });
  await measure(app, "0249 UploadProgress mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0249 UPLOADPROGRESS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
