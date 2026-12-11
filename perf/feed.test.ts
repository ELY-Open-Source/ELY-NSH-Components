import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0152 Feed: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0152" } });
  await measure(app, "0152 Feed mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0152 FEED");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
