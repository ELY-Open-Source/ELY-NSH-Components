import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0096 VideoFrame: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0096" } });
  await measure(app, "0096 VideoFrame theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
