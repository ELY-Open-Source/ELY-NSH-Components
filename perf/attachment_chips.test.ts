import { open, test } from "nsh/test";
import { measure } from "./measure";

test("2534 AttachmentChips: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "2534" } });
  await measure(app, "2534 AttachmentChips mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("2534 ATTACHMENTCHIPS");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
