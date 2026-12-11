import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2512 PotholeReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2512" } });
  await measure(app, "2512 PotholeReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2512 POTHOLEREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
