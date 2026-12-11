import { open, test } from "nsh/test";
import { measure } from "./measure";

test("1866 LinkPreviewCard: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "1866" } });
  await measure(app, "1866 LinkPreviewCard mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("1866 LINKPREVIEWCARD");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
