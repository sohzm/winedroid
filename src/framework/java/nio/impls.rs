use crate::framework::prelude::*;
use crate::native_runtime::byte_buffers;

const BYTE_BUFFER: &str = "Ljava/nio/ByteBuffer;";

fn buffer_field(name: &str) -> DexFieldId {
    DexFieldId {
        class_descriptor: BYTE_BUFFER.to_owned(),
        type_descriptor: "I".to_owned(),
        name: name.to_owned(),
    }
}

impl dyn FrameworkVm + '_ {
    fn buffer_int(&self, buffer: &DexValue, name: &str) -> Option<i32> {
        match self.read_stored_instance_field(buffer, &buffer_field(name))? {
            DexValue::Int(value) => Some(value),
            _ => None,
        }
    }

    fn set_buffer_int(&self, buffer: &DexValue, name: &str, value: i32) -> Option<()> {
        self.write_stored_instance_field(buffer, &buffer_field(name), DexValue::Int(value))
            .then_some(())
    }

    fn create_byte_buffer(&self, capacity: usize, initial: Option<Vec<u8>>) -> Option<DexValue> {
        let buffer = self.allocate_object(BYTE_BUFFER.to_owned());
        let identity = map_identity_key(&buffer);
        match initial {
            Some(bytes) => byte_buffers::create_with_bytes(&identity, bytes),
            None => byte_buffers::create(&identity, capacity),
        }
        let capacity = i32::try_from(capacity).ok()?;
        self.set_buffer_int(&buffer, "capacity", capacity)?;
        self.set_buffer_int(&buffer, "position", 0)?;
        self.set_buffer_int(&buffer, "limit", capacity)?;
        self.set_buffer_int(&buffer, "order", 0)?;
        Some(buffer)
    }

    fn charset_name(value: &DexValue) -> Option<String> {
        match value {
            DexValue::Reference(reference) => reference
                .strip_prefix("Ljava/nio/charset/Charset;:")
                .map(str::to_owned),
            DexValue::String(text) => Some(text.to_string()),
            _ => None,
        }
    }

    // cite: libcore String.java#String(byte[], Charset)
    pub(crate) fn initialize_string_from_encoded_bytes(
        &self,
        invocation: &DexInvocation,
    ) -> Option<()> {
        if invocation.arguments.len() != 3 {
            return None;
        }
        let bytes = self.byte_array_contents(&invocation.arguments[1])?;
        let charset = crate::framework::java::nio::charset::canonical_charset_name(
            &Self::charset_name(&invocation.arguments[2])?,
        );
        let text = match charset.as_str() {
            "ISO-8859-1" | "US-ASCII" => bytes.iter().map(|byte| char::from(*byte)).collect(),
            _ => String::from_utf8_lossy(&bytes).into_owned(),
        };
        let key = map_identity_key(&invocation.arguments[0]);
        self.framework()
            .text
            .borrow_mut()
            .string_values
            .insert(key, text);
        Some(())
    }

    // cite: libcore String.java#getBytes(Charset)
    pub(crate) fn string_encoded_bytes(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let text = self.string_text(invocation.arguments.first()?)?;
        let charset = match invocation.arguments.get(1) {
            Some(value) => crate::framework::java::nio::charset::canonical_charset_name(
                &Self::charset_name(value)?,
            ),
            None => "UTF-8".to_owned(),
        };
        let bytes: Vec<u8> = match charset.as_str() {
            "ISO-8859-1" | "US-ASCII" => text
                .chars()
                .map(|character| u8::try_from(u32::from(character)).unwrap_or(b'?'))
                .collect(),
            _ => text.into_bytes(),
        };
        self.allocate_byte_array(&bytes)
    }

    // cite: libcore ByteBuffer.java#allocateDirect
    pub(crate) fn byte_buffer_allocate(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 1 {
            return None;
        }
        let DexValue::Int(capacity) = invocation.arguments[0] else {
            return None;
        };
        let capacity = usize::try_from(capacity).ok()?;
        self.create_byte_buffer(capacity, None)
    }

    // cite: libcore ByteBuffer.java#wrap
    pub(crate) fn byte_buffer_wrap(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 1 {
            return None;
        }
        let bytes = self.byte_array_contents(&invocation.arguments[0])?;
        let capacity = bytes.len();
        self.create_byte_buffer(capacity, Some(bytes))
    }

    pub(crate) fn byte_array_contents(&self, array: &DexValue) -> Option<Vec<u8>> {
        if let DexValue::String(text) = array {
            return Some(text.as_bytes().to_vec());
        }
        let length = self.array_length(array)?;
        let mut bytes = Vec::with_capacity(usize::try_from(length).ok()?);
        for index in 0..length {
            let value = self.read_array_value(array, index)?;
            bytes.push(match value {
                DexValue::Int(value) => value as u8,
                DexValue::Uninitialized => 0,
                _ => return None,
            });
        }
        Some(bytes)
    }

    pub(crate) fn allocate_byte_array(&self, bytes: &[u8]) -> Option<DexValue> {
        let length = i32::try_from(bytes.len()).ok()?;
        let array = self.allocate_array("[B".to_owned(), length)?;
        for (index, byte) in bytes.iter().enumerate() {
            self.write_array_value(&array, index as i32, DexValue::Int(i32::from(*byte)));
        }
        Some(array)
    }

    fn buffer_bounds(&self, buffer: &DexValue) -> Option<(String, usize, usize, usize)> {
        let identity = map_identity_key(buffer);
        let position = usize::try_from(self.buffer_int(buffer, "position")?).ok()?;
        let limit = usize::try_from(self.buffer_int(buffer, "limit")?).ok()?;
        let capacity = usize::try_from(self.buffer_int(buffer, "capacity")?).ok()?;
        (position <= limit && limit <= capacity).then_some((identity, position, limit, capacity))
    }

    // cite: libcore Buffer.java#position
    pub(crate) fn byte_buffer_position(&self, invocation: &DexInvocation) -> Option<i32> {
        self.buffer_int(invocation.arguments.first()?, "position")
    }

    // cite: libcore Buffer.java#position(int)
    pub(crate) fn byte_buffer_set_position(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Int(position) = invocation.arguments[1] else {
            return None;
        };
        let limit = self.buffer_int(&invocation.arguments[0], "limit")?;
        if position < 0 || position > limit {
            return None;
        }
        self.set_buffer_int(&invocation.arguments[0], "position", position)?;
        Some(invocation.arguments[0].clone())
    }

    // cite: libcore Buffer.java#limit
    pub(crate) fn byte_buffer_limit(&self, invocation: &DexInvocation) -> Option<i32> {
        self.buffer_int(invocation.arguments.first()?, "limit")
    }

    // cite: libcore Buffer.java#limit(int)
    pub(crate) fn byte_buffer_set_limit(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Int(limit) = invocation.arguments[1] else {
            return None;
        };
        let capacity = self.buffer_int(&invocation.arguments[0], "capacity")?;
        let position = self.buffer_int(&invocation.arguments[0], "position")?;
        if limit < 0 || limit > capacity || position > limit {
            return None;
        }
        self.set_buffer_int(&invocation.arguments[0], "limit", limit)?;
        Some(invocation.arguments[0].clone())
    }

    // cite: libcore Buffer.java#capacity
    pub(crate) fn byte_buffer_capacity(&self, invocation: &DexInvocation) -> Option<i32> {
        self.buffer_int(invocation.arguments.first()?, "capacity")
    }

    // cite: libcore Buffer.java#remaining
    pub(crate) fn byte_buffer_remaining(&self, invocation: &DexInvocation) -> Option<i32> {
        let buffer = invocation.arguments.first()?;
        Some(self.buffer_int(buffer, "limit")? - self.buffer_int(buffer, "position")?)
    }

    // cite: libcore Buffer.java#hasRemaining
    pub(crate) fn byte_buffer_has_remaining(&self, invocation: &DexInvocation) -> Option<bool> {
        Some(self.byte_buffer_remaining(invocation)? > 0)
    }

    // cite: libcore Buffer.java#flip
    pub(crate) fn byte_buffer_flip(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let buffer = invocation.arguments.first()?;
        let position = self.buffer_int(buffer, "position")?;
        self.set_buffer_int(buffer, "limit", position)?;
        self.set_buffer_int(buffer, "position", 0)?;
        Some(buffer.clone())
    }

    // cite: libcore Buffer.java#rewind
    pub(crate) fn byte_buffer_rewind(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let buffer = invocation.arguments.first()?;
        self.set_buffer_int(buffer, "position", 0)?;
        Some(buffer.clone())
    }

    // cite: libcore Buffer.java#clear
    pub(crate) fn byte_buffer_clear(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let buffer = invocation.arguments.first()?;
        let capacity = self.buffer_int(buffer, "capacity")?;
        self.set_buffer_int(buffer, "position", 0)?;
        self.set_buffer_int(buffer, "limit", capacity)?;
        Some(buffer.clone())
    }

    fn buffer_order(&self, buffer: &DexValue) -> Option<bool> {
        Some(self.buffer_int(buffer, "order")? != 0)
    }

    // cite: libcore ByteOrder.java#LITTLE_ENDIAN
    pub(crate) fn byte_buffer_order(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let buffer = invocation.arguments.first()?;
        let name = if self.buffer_order(buffer)? {
            "little"
        } else {
            "big"
        };
        Some(DexValue::Reference(std::rc::Rc::from(format!(
            "Ljava/nio/ByteOrder;:{name}"
        ))))
    }

    // cite: libcore ByteBuffer.java#order(ByteOrder)
    pub(crate) fn byte_buffer_set_order(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Reference(order) = &invocation.arguments[1] else {
            return None;
        };
        let little = if order.ends_with(":little") {
            1
        } else if order.ends_with(":big") {
            0
        } else {
            return None;
        };
        self.set_buffer_int(&invocation.arguments[0], "order", little)?;
        Some(invocation.arguments[0].clone())
    }

    fn put_buffer_bytes(&self, buffer: &DexValue, bytes: &[u8]) -> Option<DexValue> {
        let (identity, position, limit, _) = self.buffer_bounds(buffer)?;
        let end = position.checked_add(bytes.len())?;
        if end > limit {
            return None;
        }
        if !byte_buffers::write(&identity, position, bytes) {
            return None;
        }
        self.set_buffer_int(buffer, "position", i32::try_from(end).ok()?)?;
        Some(buffer.clone())
    }

    // cite: libcore ByteBuffer.java#put(byte)
    pub(crate) fn byte_buffer_put_byte(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Int(value) = invocation.arguments[1] else {
            return None;
        };
        self.put_buffer_bytes(&invocation.arguments[0], &[value as u8])
    }

    // cite: libcore ByteBuffer.java#put(byte[])
    pub(crate) fn byte_buffer_put_bytes(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let bytes = self.byte_array_contents(&invocation.arguments[1])?;
        self.put_buffer_bytes(&invocation.arguments[0], &bytes)
    }

    // cite: libcore ByteBuffer.java#put(byte[], int, int)
    pub(crate) fn byte_buffer_put_bytes_range(
        &self,
        invocation: &DexInvocation,
    ) -> Option<DexValue> {
        if invocation.arguments.len() != 4 {
            return None;
        }
        let bytes = self.byte_array_contents(&invocation.arguments[1])?;
        let DexValue::Int(offset) = invocation.arguments[2] else {
            return None;
        };
        let DexValue::Int(length) = invocation.arguments[3] else {
            return None;
        };
        let offset = usize::try_from(offset).ok()?;
        let length = usize::try_from(length).ok()?;
        let slice = bytes.get(offset..offset.checked_add(length)?)?;
        self.put_buffer_bytes(&invocation.arguments[0], slice)
    }

    fn put_buffer_scalar(&self, buffer: &DexValue, bytes: &[u8]) -> Option<DexValue> {
        self.put_buffer_bytes(buffer, bytes)
    }

    fn scalar_bytes(&self, buffer: &DexValue, value: u64, width: usize) -> Vec<u8> {
        let little = self.buffer_order(buffer).unwrap_or(false);
        let mut bytes = value.to_le_bytes()[..width].to_vec();
        if !little {
            bytes.reverse();
        }
        bytes
    }

    // cite: libcore ByteBuffer.java#putShort
    pub(crate) fn byte_buffer_put_short(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Int(value) = invocation.arguments[1] else {
            return None;
        };
        let bytes = self.scalar_bytes(&invocation.arguments[0], value as u32 as u64, 2);
        self.put_buffer_scalar(&invocation.arguments[0], &bytes)
    }

    // cite: libcore ByteBuffer.java#putInt
    pub(crate) fn byte_buffer_put_int(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Int(value) = invocation.arguments[1] else {
            return None;
        };
        let bytes = self.scalar_bytes(&invocation.arguments[0], value as u32 as u64, 4);
        self.put_buffer_scalar(&invocation.arguments[0], &bytes)
    }

    // cite: libcore ByteBuffer.java#putLong
    pub(crate) fn byte_buffer_put_long(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Long(value) = invocation.arguments[1] else {
            return None;
        };
        let bytes = self.scalar_bytes(&invocation.arguments[0], value as u64, 8);
        self.put_buffer_scalar(&invocation.arguments[0], &bytes)
    }

    // cite: libcore ByteBuffer.java#putFloat
    pub(crate) fn byte_buffer_put_float(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let DexValue::Float(value) = invocation.arguments[1] else {
            return None;
        };
        let bytes = self.scalar_bytes(&invocation.arguments[0], value.to_bits() as u64, 4);
        self.put_buffer_scalar(&invocation.arguments[0], &bytes)
    }

    // cite: libcore ByteBuffer.java#putDouble
    pub(crate) fn byte_buffer_put_double(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 3 {
            return None;
        }
        let DexValue::Long(bits) = invocation.arguments[1] else {
            return None;
        };
        let DexValue::Long(high_slot_bits) = invocation.arguments[2] else {
            return None;
        };
        if bits != high_slot_bits {
            return None;
        }
        let bytes = self.scalar_bytes(&invocation.arguments[0], bits as u64, 8);
        self.put_buffer_scalar(&invocation.arguments[0], &bytes)
    }

    fn get_buffer_scalar(&self, buffer: &DexValue, width: usize) -> Option<u64> {
        let (identity, position, limit, _) = self.buffer_bounds(buffer)?;
        let end = position.checked_add(width)?;
        if end > limit {
            return None;
        }
        let mut bytes = byte_buffers::read(&identity, position, width)?;
        if !self.buffer_order(buffer)? {
            bytes.reverse();
        }
        let mut value = [0u8; 8];
        value[..width].copy_from_slice(&bytes);
        self.set_buffer_int(buffer, "position", i32::try_from(end).ok()?)?;
        Some(u64::from_le_bytes(value))
    }

    // cite: libcore ByteBuffer.java#get
    pub(crate) fn byte_buffer_get_byte(&self, invocation: &DexInvocation) -> Option<i32> {
        let value = self.get_buffer_scalar(invocation.arguments.first()?, 1)?;
        Some(value as u8 as i8 as i32)
    }

    // cite: libcore ByteBuffer.java#getShort
    pub(crate) fn byte_buffer_get_short(&self, invocation: &DexInvocation) -> Option<i32> {
        let value = self.get_buffer_scalar(invocation.arguments.first()?, 2)?;
        Some(value as u16 as i16 as i32)
    }

    // cite: libcore ByteBuffer.java#getInt
    pub(crate) fn byte_buffer_get_int(&self, invocation: &DexInvocation) -> Option<i32> {
        Some(self.get_buffer_scalar(invocation.arguments.first()?, 4)? as u32 as i32)
    }

    // cite: libcore ByteBuffer.java#getLong
    pub(crate) fn byte_buffer_get_long(&self, invocation: &DexInvocation) -> Option<i64> {
        Some(self.get_buffer_scalar(invocation.arguments.first()?, 8)? as i64)
    }

    // cite: libcore ByteBuffer.java#getFloat
    pub(crate) fn byte_buffer_get_float(&self, invocation: &DexInvocation) -> Option<f32> {
        Some(f32::from_bits(
            self.get_buffer_scalar(invocation.arguments.first()?, 4)? as u32,
        ))
    }

    // cite: libcore ByteBuffer.java#getDouble
    pub(crate) fn byte_buffer_get_double(&self, invocation: &DexInvocation) -> Option<i64> {
        self.get_buffer_scalar(invocation.arguments.first()?, 8)
            .map(|bits| bits as i64)
    }

    // cite: libcore ByteBuffer.java#getChar
    pub(crate) fn byte_buffer_get_char(&self, invocation: &DexInvocation) -> Option<i32> {
        Some(self.get_buffer_scalar(invocation.arguments.first()?, 2)? as u16 as i32)
    }

    // cite: libcore ByteBuffer.java#get(byte[])
    pub(crate) fn byte_buffer_get_bytes(&self, invocation: &DexInvocation) -> Option<DexValue> {
        if invocation.arguments.len() != 2 {
            return None;
        }
        let buffer = &invocation.arguments[0];
        let (identity, position, limit, _) = self.buffer_bounds(buffer)?;
        let length = self.array_length(&invocation.arguments[1])?;
        let length_usize = usize::try_from(length).ok()?;
        let end = position.checked_add(length_usize)?;
        if end > limit {
            return None;
        }
        let bytes = byte_buffers::read(&identity, position, length_usize)?;
        for (index, byte) in bytes.iter().enumerate() {
            self.write_array_value(
                &invocation.arguments[1],
                index as i32,
                DexValue::Int(i32::from(*byte)),
            );
        }
        self.set_buffer_int(buffer, "position", i32::try_from(end).ok()?)?;
        Some(buffer.clone())
    }

    // cite: libcore ByteBuffer.java#array
    pub(crate) fn byte_buffer_array(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let buffer = invocation.arguments.first()?;
        let (identity, _, _, capacity) = self.buffer_bounds(buffer)?;
        let bytes = byte_buffers::read(&identity, 0, capacity)?;
        self.allocate_byte_array(&bytes)
    }

    // cite: libcore ByteBuffer.java#arrayOffset
    pub(crate) fn byte_buffer_array_offset(&self, _invocation: &DexInvocation) -> Option<i32> {
        Some(0)
    }

    // cite: libcore ByteBuffer.java#hasArray
    pub(crate) fn byte_buffer_has_array(&self, _invocation: &DexInvocation) -> Option<bool> {
        Some(false)
    }

    // cite: libcore ByteBuffer.java#isDirect
    pub(crate) fn byte_buffer_is_direct(&self, _invocation: &DexInvocation) -> Option<bool> {
        Some(true)
    }

    // cite: libcore ByteBuffer.java#duplicate
    pub(crate) fn byte_buffer_duplicate(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let source = invocation.arguments.first()?;
        let (identity, position, limit, capacity) = self.buffer_bounds(source)?;
        let bytes = byte_buffers::read(&identity, 0, capacity)?;
        let copy = self.create_byte_buffer(capacity, Some(bytes))?;
        self.set_buffer_int(&copy, "position", i32::try_from(position).ok()?)?;
        self.set_buffer_int(&copy, "limit", i32::try_from(limit).ok()?)?;
        let order = self.buffer_int(source, "order")?;
        self.set_buffer_int(&copy, "order", order)?;
        Some(copy)
    }

    // cite: libcore ByteBuffer.java#slice
    pub(crate) fn byte_buffer_slice(&self, invocation: &DexInvocation) -> Option<DexValue> {
        let source = invocation.arguments.first()?;
        let (identity, position, limit, capacity) = self.buffer_bounds(source)?;
        let bytes = byte_buffers::read(&identity, position, limit - position)?;
        let length = bytes.len();
        let slice = self.create_byte_buffer(length, Some(bytes))?;
        self.set_buffer_int(&slice, "limit", i32::try_from(length).ok()?)?;
        let _ = capacity;
        Some(slice)
    }
}
