import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1738 InRideMap: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1738" } });
  await measure(app, "1738 InRideMap mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1738 INRIDEMAP");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
