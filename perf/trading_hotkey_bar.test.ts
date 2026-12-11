import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0395 TradingHotkeyBar: fires each action by press", async () => {
  const app = await open("../App.tsx", { storage: { page: "0395" } });
  await app.press("0395 TRADINGHOTKEYBAR");
  await measure(app, "0395 TradingHotkeyBar presses", async () => {
    for (const action of ["BUY [F1]", "SELL [F2]", "CANCEL ALL [F3]", "FLATTEN [F4]"]) {
      await app.press(action);
      await app.waitFor(`LAST: ${action.split(" [")[0]}`);
    }
  });
}, 60_000);
