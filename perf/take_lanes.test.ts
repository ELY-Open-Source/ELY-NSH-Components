import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1290 TakeLanes: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1290" } });
  await measure(app, "1290 TakeLanes theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
