import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0456 AccountOverviewHeader: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0456" } });
  await measure(app, "0456 AccountOverviewHeader mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0456 ACCOUNTOVERVIEWHEADER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
