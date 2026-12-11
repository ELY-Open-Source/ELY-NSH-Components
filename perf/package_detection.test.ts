import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1551 PackageDetection: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1551" } });
  await measure(app, "1551 PackageDetection mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1551 PACKAGEDETECTION");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
