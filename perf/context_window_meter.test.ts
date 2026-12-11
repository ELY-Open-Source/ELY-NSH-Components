import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2544 ContextWindowMeter: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2544" } });
  await measure(app, "2544 ContextWindowMeter mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2544 CONTEXTWINDOWMETER");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
