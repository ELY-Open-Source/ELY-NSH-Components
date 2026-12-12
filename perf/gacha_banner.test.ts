import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2153 GachaBanner: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2153" } });
  await measure(app, "2153 GachaBanner theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
