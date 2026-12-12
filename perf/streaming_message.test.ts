import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2529 StreamingMessage: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2529" } });
  await measure(app, "2529 StreamingMessage theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
