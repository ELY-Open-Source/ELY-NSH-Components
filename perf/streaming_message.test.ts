import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2529 StreamingMessage: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2529" } });
  await measure(app, "2529 StreamingMessage mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2529 STREAMINGMESSAGE");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
