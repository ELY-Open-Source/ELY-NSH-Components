import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0801 ExceptionReport: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0801" } });
  await measure(app, "0801 ExceptionReport mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0801 EXCEPTIONREPORT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
