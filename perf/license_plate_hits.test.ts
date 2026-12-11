import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2495 LicensePlateHits: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2495" } });
  await measure(app, "2495 LicensePlateHits mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2495 LICENSEPLATEHITS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
