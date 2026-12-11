import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0267 SpreadsheetGrid: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0267" } });
  await measure(app, "0267 SpreadsheetGrid mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0267 SPREADSHEETGRID");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
