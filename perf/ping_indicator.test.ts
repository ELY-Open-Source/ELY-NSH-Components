import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2137 PingIndicator: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2137" } });
  await measure(app, "2137 PingIndicator mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2137 PINGINDICATOR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
