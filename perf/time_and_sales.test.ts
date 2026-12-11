import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0367 TimeAndSales: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0367" } });
  await measure(app, "0367 TimeAndSales mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0367 TIMEANDSALES");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
