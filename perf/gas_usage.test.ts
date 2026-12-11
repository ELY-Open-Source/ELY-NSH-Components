import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1570 GasUsage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1570" } });
  await measure(app, "1570 GasUsage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1570 GASUSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
