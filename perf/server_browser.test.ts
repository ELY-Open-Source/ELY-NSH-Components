import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2136 ServerBrowser: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2136" } });
  await measure(app, "2136 ServerBrowser theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
