import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0731 ScanToVerify: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0731" } });
  await measure(app, "0731 ScanToVerify theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
