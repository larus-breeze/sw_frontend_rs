use byteorder::{ByteOrder, LittleEndian as LE};

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Frame {
    Legacy(CanFrame),
    Specific(SpecificFrame),
    Generic(GenericFrame),
    IsMaster(bool),
}

impl Frame {
    pub fn specific(can_frame: CanFrame, specific_id: u16, object_id: u16) -> Self {
        let specific_frame = SpecificFrame {
            can_frame,
            specific_id,
            object_id,
        };
        Frame::Specific(specific_frame)
    }

    pub fn generic(can_frame: CanFrame, generic_id: u16) -> Self {
        let generic_frame = GenericFrame {
            can_frame,
            generic_id,
        };
        Frame::Generic(generic_frame)
    }

    pub fn basic_frame(&self) -> CanFrame {
        match self {
            Frame::Legacy(can_frame) => *can_frame,
            Frame::Specific(frame) => frame.can_frame,
            Frame::Generic(frame) => frame.can_frame,
            Frame::IsMaster(_) => CanFrame::empty_from_id(0),
        }
    }
}

impl core::fmt::Debug for Frame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        match self {
            Frame::Generic(frame) => write!(f, "{:?}", frame),
            Frame::Legacy(frame) => write!(f, "{:?}", frame),
            Frame::Specific(frame) => write!(f, "{:?}", frame),
            Frame::IsMaster(is_master) => write!(f, "IsMaster: {}", is_master),
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct SpecificFrame {
    pub can_frame: CanFrame,
    pub specific_id: u16,
    pub object_id: u16,
}

impl core::fmt::Debug for SpecificFrame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "spec_id 0x{:x} obj_id 0x{:x} {:?}",
            self.specific_id, self.object_id, self.can_frame
        )
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct GenericFrame {
    pub can_frame: CanFrame,
    pub generic_id: u16,
}

impl core::fmt::Debug for GenericFrame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(f, "gen_id 0x{:x} {:?}", self.generic_id, self.can_frame)
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub struct CanFrame {
    pub id: u16,
    pub rtr: bool,
    pub len: u8,
    pub data: [u8; 8],
}

impl core::fmt::Debug for CanFrame {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        write!(
            f,
            "can_id 0x{:x} data 0x{:02x}{:02x}{:02x}{:02x}_{:02x}{:02x}{:02x}{:02x}]",
            self.id,
            self.data[0],
            self.data[1],
            self.data[2],
            self.data[3],
            self.data[4],
            self.data[5],
            self.data[6],
            self.data[7]
        )
    }
}

#[allow(unused)]
impl CanFrame {
    pub fn empty_from_id(id: u16) -> Self {
        CanFrame {
            id,
            rtr: false,
            len: 0,
            data: [0u8; 8],
        }
    }

    pub fn remote_trans_rq(id: u16, len: u8) -> Self {
        CanFrame {
            id,
            rtr: true,
            len,
            data: [0u8; 8],
        }
    }

    pub fn from_slice(id: u16, src: &[u8]) -> Self {
        let mut data = [0u8; 8];
        let len = src.len();
        data[..len].copy_from_slice(&src[..len]);
        CanFrame {
            id,
            rtr: false,
            len: len as u8,
            data,
        }
    }

    pub fn reader(&self) -> Reader<'_> {
        Reader::new(self.data())
    }

    pub fn id(&self) -> u16 {
        self.id
    }

    pub fn set_id(&mut self, id: u16) {
        self.id = id;
    }

    pub fn is_heartbeat(&self) -> bool {
        (self.id >= 0x400) && ((self.id & 0x00f) == 0)
    }

    pub fn generic_id(&self) -> Option<u16> {
        if self.id >= 0x400 {
            Some(self.id & 0x00f)
        } else {
            None
        }
    }

    pub fn specific_id(&self) -> Option<u16> {
        if self.id < 0x400 {
            Some(self.id & 0x00f)
        } else {
            None
        }
    }

    pub fn is_rtr(&self) -> bool {
        self.rtr
    }

    pub fn data(&self) -> &[u8] {
        &self.data[..self.len as usize]
    }

    pub fn dlc(&self) -> u8 {
        self.len
    }

    pub fn vda(&self) -> u16 {
        (self.id & 0x3f0) >> 4
    }

    pub fn read_u32(&self, idx: usize) -> u32 {
        LE::read_u32(&self.data[idx..idx + 4])
    }

    pub fn read_u16(&self, idx: usize) -> u16 {
        LE::read_u16(&self.data[idx..idx + 2])
    }

    pub fn read_u8(&self, idx: usize) -> u8 {
        self.data[idx]
    }

    pub fn read_i32(&self, idx: usize) -> i32 {
        LE::read_u32(&self.data[idx..idx + 4]) as i32
    }

    pub fn read_i16(&self, idx: usize) -> i16 {
        LE::read_u16(&self.data[idx..idx + 2]) as i16
    }

    pub fn read_i8(&self, idx: usize) -> i8 {
        self.data[idx] as i8
    }

    pub fn read_f32(&self, idx: usize) -> f32 {
        LE::read_f32(&self.data[idx..idx + 4])
    }

    pub fn read_opt_f32(&self, idx: usize) -> Option<f32> {
        let value = LE::read_f32(&self.data[idx..idx + 4]);
        if value.is_normal() || value == 0.00 {
            Some(value)
        } else {
            None
        }
    }

    pub fn push_u32(mut self, val: u32) -> Self {
        let idx = self.len as usize;
        self.len += 4;
        LE::write_u32(&mut self.data[idx..(self.len as usize)], val);
        self
    }

    pub fn push_u16(mut self, val: u16) -> Self {
        let idx = self.len as usize;
        self.len += 2;
        LE::write_u16(&mut self.data[idx..(self.len as usize)], val);
        self
    }

    pub fn push_u8(mut self, val: u8) -> Self {
        self.data[self.len as usize] = val;
        self.len += 1;
        self
    }

    pub fn push_i32(mut self, val: i32) -> Self {
        let idx = self.len as usize;
        self.len += 4;
        LE::write_i32(&mut self.data[idx..(self.len as usize)], val);
        self
    }

    pub fn push_i16(mut self, val: i16) -> Self {
        let idx = self.len as usize;
        self.len += 2;
        LE::write_i16(&mut self.data[idx..(self.len as usize)], val);
        self
    }

    pub fn push_i8(mut self, val: i8) -> Self {
        self.data[self.len as usize] = val as u8;
        self.len += 1;
        self
    }

    pub fn push_f32(mut self, val: f32) -> Self {
        let idx = self.len as usize;
        self.len += 4;
        LE::write_f32(&mut self.data[idx..(self.len as usize)], val);
        self
    }

    pub fn push_slice(mut self, src: &[u8]) -> Self {
        let idx = self.len as usize;
        let len = src.len();
        self.len += len as u8;
        self.data[idx..idx + len].copy_from_slice(src);
        self
    }
}

#[cfg(test)]
mod tests {
    use crate::CanFrame;

    #[test]
    fn is_heartbeat() {
        let can_frame = CanFrame::empty_from_id(0x400);
        assert_eq!(can_frame.is_heartbeat(), true);
        let can_frame = CanFrame::empty_from_id(0x610);
        assert_eq!(can_frame.is_heartbeat(), true);
        let can_frame = CanFrame::empty_from_id(0x611);
        assert_eq!(can_frame.is_heartbeat(), false);
        let can_frame = CanFrame::empty_from_id(0x300);
        assert_eq!(can_frame.is_heartbeat(), false);
    }

    #[test]
    fn generic_id() {
        let can_frame = CanFrame::empty_from_id(0x400);
        assert_eq!(can_frame.generic_id(), Some(0));
        let can_frame = CanFrame::empty_from_id(0x613);
        assert_eq!(can_frame.generic_id(), Some(3));
        let can_frame = CanFrame::empty_from_id(0x61f);
        assert_eq!(can_frame.generic_id(), Some(15));
        let can_frame = CanFrame::empty_from_id(0x3ff);
        assert_eq!(can_frame.generic_id(), None);
        let can_frame = CanFrame::empty_from_id(0x123);
        assert_eq!(can_frame.generic_id(), None);
    }

    #[test]
    fn specific_id() {
        let can_frame = CanFrame::empty_from_id(0x400);
        assert_eq!(can_frame.specific_id(), None);
        let can_frame = CanFrame::empty_from_id(0x613);
        assert_eq!(can_frame.specific_id(), None);
        let can_frame = CanFrame::empty_from_id(0x31f);
        assert_eq!(can_frame.specific_id(), Some(15));
        let can_frame = CanFrame::empty_from_id(0x3ff);
        assert_eq!(can_frame.specific_id(), Some(15));
        let can_frame = CanFrame::empty_from_id(0x123);
        assert_eq!(can_frame.specific_id(), Some(3));
    }
}

pub struct Reader<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    #[inline]
    #[allow(unused)]
    pub fn as_slice(&self) -> &[u8] {
        self.data
    }

    #[inline]
    #[allow(unused)]
    pub fn new(data: &'a [u8]) -> Self {
        Reader { data, pos: 0 }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_u32(&mut self) -> Option<u32> {
        if self.pos <= self.data.len() - 4 {
            let idx = self.pos;
            self.pos += 4;
            Some(LE::read_u32(&self.data[idx..self.pos]))
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_u16(&mut self) -> Option<u16> {
        if self.pos <= self.data.len() - 2 {
            let idx = self.pos;
            self.pos += 2;
            Some(LE::read_u16(&self.data[idx..self.pos]))
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_u8(&mut self) -> Option<u8> {
        if self.pos < self.data.len() {
            let idx = self.pos;
            self.pos += 1;
            Some(self.data[idx])
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_i32(&mut self) -> Option<i32> {
        if self.pos <= self.data.len() - 4 {
            let idx = self.pos;
            self.pos += 4;
            Some(LE::read_i32(&self.data[idx..self.pos]))
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_i16(&mut self) -> Option<i16> {
        if self.pos <= self.data.len() - 2 {
            let idx = self.pos;
            self.pos += 2;
            Some(LE::read_i16(&self.data[idx..self.pos]))
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_i8(&mut self) -> Option<i8> {
        if self.pos < self.data.len() {
            let idx = self.pos;
            self.pos += 1;
            Some(self.data[idx] as i8)
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_f32(&mut self) -> Option<f32> {
        if self.pos <= self.data.len() - 4 {
            let idx = self.pos;
            self.pos += 4;
            let value = LE::read_f32(&self.data[idx..self.pos]);
            if value.is_finite() {
                Some(value)
            } else {
                None
            }
        } else {
            None
        }
    }

    #[inline]
    #[allow(unused)]
    pub fn pop_f64(&mut self) -> Option<f64> {
        if self.pos <= self.data.len() - 8 {
            let idx = self.pos;
            self.pos += 8;
            let value = LE::read_f64(&self.data[idx..self.pos]);
            if value.is_finite() {
                Some(value)
            } else {
                None
            }
        } else {
            None
        }
    }
}
