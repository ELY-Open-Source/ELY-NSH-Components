import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0242 Scrubber: switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0242" } });
  await measure(app, "0242 Scrubber theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
