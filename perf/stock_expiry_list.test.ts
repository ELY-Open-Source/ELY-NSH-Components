import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0906 StockExpiryList: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0906" } });
  await measure(app, "0906 StockExpiryList mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0906 STOCKEXPIRYLIST");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
