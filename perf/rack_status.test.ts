import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2341 RackStatus: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2341" } });
  await measure(app, "2341 RackStatus theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
