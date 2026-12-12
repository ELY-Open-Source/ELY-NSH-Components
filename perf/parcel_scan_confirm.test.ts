import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0782 ParcelScanConfirm: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0782" } });
  await measure(app, "0782 ParcelScanConfirm theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
