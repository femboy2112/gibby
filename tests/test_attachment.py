import unittest

from gibby.attachment import Lease, Mode, Slot


class AttachmentTests(unittest.TestCase):
    def test_normal_lifecycle(self):
        s = Slot("tab-a")
        self.assertIs(s.mode, Mode.TERMINAL)
        t = s.offer()
        self.assertIs(s.mode, Mode.PENDING)
        self.assertFalse(s.accepts_frame(t))
        self.assertTrue(s.activate(t))
        self.assertTrue(s.accepts_frame(t))
        self.assertTrue(s.finish(t))
        self.assertIs(s.mode, Mode.TERMINAL)
        self.assertFalse(s.accepts_frame(t))

    def test_wrong_tab_isolated(self):
        a, b = Slot("a"), Slot("b")
        ta, tb = a.offer(), b.offer()
        self.assertFalse(b.activate(ta))
        self.assertTrue(b.activate(tb))
        self.assertFalse(b.finish(ta))
        self.assertTrue(b.accepts_frame(tb))
        self.assertIs(a.mode, Mode.PENDING)

    def test_wrong_nonce_rejected(self):
        s = Slot("a")
        t = s.offer()
        self.assertFalse(s.activate(Lease(t.tab_id, t.epoch, "forged")))
        self.assertTrue(s.activate(t))

    def test_stale_lease_after_disconnect(self):
        s = Slot("a")
        old = s.offer()
        s.activate(old)
        s.restore()
        new = s.offer()
        self.assertGreater(new.epoch, old.epoch)
        self.assertFalse(s.activate(old))
        self.assertTrue(s.activate(new))
        self.assertFalse(s.finish(old))
        self.assertTrue(s.accepts_frame(new))

    def test_duplicate_offer_and_activate(self):
        s = Slot("a")
        t = s.offer()
        with self.assertRaises(RuntimeError):
            s.offer()
        self.assertTrue(s.activate(t))
        self.assertFalse(s.activate(t))
        with self.assertRaises(RuntimeError):
            s.offer()

    def test_pending_cancel(self):
        s = Slot("a")
        t = s.offer()
        self.assertTrue(s.finish(t))
        self.assertFalse(s.activate(t))
        self.assertIs(s.mode, Mode.TERMINAL)

    def test_idempotent_host_restore(self):
        s = Slot("a")
        s.restore()
        self.assertEqual(s.epoch, 0)
        t = s.offer()
        s.activate(t)
        s.restore()
        epoch = s.epoch
        s.restore()
        self.assertEqual(s.epoch, epoch)
        self.assertFalse(s.finish(t))

    def test_reused_identity_still_rejects_old_nonce(self):
        old = Slot("a").offer()
        new = Slot("a")
        new.offer()
        self.assertFalse(new.activate(old))

    def test_empty_tab_rejected(self):
        with self.assertRaises(ValueError):
            Slot("")


if __name__ == "__main__":
    unittest.main()
