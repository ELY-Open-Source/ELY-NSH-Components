import { open, test } from "nsh/test";
import { measure } from "./measure";

test("0254 AttachmentBar: mounts and switches themes", async () => {
  const app = await open("../App.tsx", { storage: { page: "0254" } });
  await measure(app, "0254 AttachmentBar mount and theme", async () => {
    for (const theme of ["AMBER", "VOLT", "AMBER", "VOLT"]) {
      await app.press("0254 ATTACHMENTBAR");
      await app.press(theme);
      await app.wait(200);
    }
  });
}, 60_000);
