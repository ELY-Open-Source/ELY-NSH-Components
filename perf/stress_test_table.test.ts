import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0441 StressTestTable: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0441" } });
  await measure(app, "0441 StressTestTable mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0441 STRESSTESTTABLE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
