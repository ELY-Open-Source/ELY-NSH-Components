import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1730 DestinationSheet: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1730" } });
  await measure(app, "1730 DestinationSheet mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1730 DESTINATIONSHEET");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
