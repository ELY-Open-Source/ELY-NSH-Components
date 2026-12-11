import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1285 TransportBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1285" } });
  await measure(app, "1285 TransportBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1285 TRANSPORTBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
