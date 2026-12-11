import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2361 SettlementStatement: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2361" } });
  await measure(app, "2361 SettlementStatement mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2361 SETTLEMENTSTATEMENT");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
