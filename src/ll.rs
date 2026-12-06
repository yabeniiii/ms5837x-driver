// This code was generated using device-driver `2.2.0` (),
// a tool distributed under MIT OR Apache-2.0 by Dion Dokter <dev@diondokter.nl>
// 
// For more information about device-driver, visit the website: https://device-driver.com

/// Root block of the Ms5837 driver
#[derive(Debug)]
pub struct Ms5837<I> {
    interface: I,
    #[doc(hidden)]
    #[allow(unused)]
    base_address: u8,
}
impl<I> Ms5837<I> {
    /// Create a new instance of the device
    pub const fn new(interface: I) -> Self {
        Self { interface, base_address: 0 }
    }
    /// Drop the driver instance and reclaim the interface
    pub fn free(self) -> I {
        self.interface
    }
    /// Command operation:
    /// - Address: `30`
    #[doc(alias = "Reset")]
    pub fn reset(
        &mut self,
    ) -> ::device_driver::CommandOperation<'_, Self, u8, (), (), ()>
    where
        I: ::device_driver::CommandInterfaceBase<AddressType = u8>,
    {
        let address = self.base_address + 30;
        ::device_driver::CommandOperation::new(self, address as u8)
    }
    /// Command operation:
    /// - Address: `64`
    #[doc(alias = "ConvertPressure")]
    pub fn convert_pressure(
        &mut self,
    ) -> ::device_driver::CommandOperation<
        '_,
        Self,
        u8,
        (),
        (),
        ::device_driver::EnumRepeat<OverSamplingRatio, 2>,
    >
    where
        I: ::device_driver::CommandInterfaceBase<AddressType = u8>,
    {
        let address = self.base_address + 64;
        ::device_driver::CommandOperation::new(self, address as u8)
    }
    /// Command operation:
    /// - Address: `80`
    #[doc(alias = "ConvertTemperature")]
    pub fn convert_temperature(
        &mut self,
    ) -> ::device_driver::CommandOperation<
        '_,
        Self,
        u8,
        (),
        (),
        ::device_driver::EnumRepeat<OverSamplingRatio, 2>,
    >
    where
        I: ::device_driver::CommandInterfaceBase<AddressType = u8>,
    {
        let address = self.base_address + 80;
        ::device_driver::CommandOperation::new(self, address as u8)
    }
    /// Command operation:
    /// - Address: `0`
    #[doc(alias = "AdcRead")]
    pub fn adc_read(
        &mut self,
    ) -> ::device_driver::CommandOperation<'_, Self, u8, (), AdcRead, ()>
    where
        I: ::device_driver::CommandInterfaceBase<AddressType = u8>,
    {
        let address = self.base_address + 0;
        ::device_driver::CommandOperation::new(self, address as u8)
    }
    /// Command operation:
    /// - Address: `160`
    #[doc(alias = "PromRead")]
    pub fn prom_read(
        &mut self,
    ) -> ::device_driver::CommandOperation<
        '_,
        Self,
        u8,
        (),
        PromRead,
        ::device_driver::EnumRepeat<PromRegion, 2>,
    >
    where
        I: ::device_driver::CommandInterfaceBase<AddressType = u8>,
    {
        let address = self.base_address + 160;
        ::device_driver::CommandOperation::new(self, address as u8)
    }
}
impl<I> ::device_driver::Block for Ms5837<I> {
    type Interface = I;
    type RegisterAddressType = u8;
    type CommandAddressType = u8;
    type BufferAddressType = u8;
    type RegisterAddressMode = ();
    fn interface(&mut self) -> &mut Self::Interface {
        &mut self.interface
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
#[repr(transparent)]
pub struct AdcRead {
    #[doc(hidden)]
    /// The internal bits
    bits: [u8; 3],
}
unsafe impl ::device_driver::Fieldset for AdcRead {
    const METADATA: ::device_driver::FieldsetMetadata = ::device_driver::FieldsetMetadata::new()
        .with_byte_order(::device_driver::ByteOrder::BE);
    const ZERO: Self = Self { bits: [0; 3] };
}
impl AdcRead {
    /// `23:0` - Read the `value` field.
    ///
    #[must_use]
    pub fn value(&self) -> u32 {
        let start = 0;
        let end = 23;
        let raw = unsafe {
            ::device_driver::ops::load::<
                u32,
                ::device_driver::ops::BE,
            >(&self.bits, start, end)
        };
        raw
    }
}
impl Default for AdcRead {
    fn default() -> Self {
        <Self as ::device_driver::Fieldset>::ZERO
    }
}
impl From<[u8; 3]> for AdcRead {
    fn from(bits: [u8; 3]) -> Self {
        Self { bits }
    }
}
impl From<AdcRead> for [u8; 3] {
    fn from(val: AdcRead) -> Self {
        val.bits
    }
}
impl core::fmt::Debug for AdcRead {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        let mut d = f.debug_struct("AdcRead");
        d.field("value", &self.value());
        d.finish()
    }
}
impl core::ops::BitAnd for AdcRead {
    type Output = Self;
    fn bitand(mut self, rhs: Self) -> Self::Output {
        self &= rhs;
        self
    }
}
impl core::ops::BitAndAssign for AdcRead {
    fn bitand_assign(&mut self, rhs: Self) {
        for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
            *l &= *r;
        }
    }
}
impl core::ops::BitOr for AdcRead {
    type Output = Self;
    fn bitor(mut self, rhs: Self) -> Self::Output {
        self |= rhs;
        self
    }
}
impl core::ops::BitOrAssign for AdcRead {
    fn bitor_assign(&mut self, rhs: Self) {
        for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
            *l |= *r;
        }
    }
}
impl core::ops::BitXor for AdcRead {
    type Output = Self;
    fn bitxor(mut self, rhs: Self) -> Self::Output {
        self ^= rhs;
        self
    }
}
impl core::ops::BitXorAssign for AdcRead {
    fn bitxor_assign(&mut self, rhs: Self) {
        for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
            *l ^= *r;
        }
    }
}
impl core::ops::Not for AdcRead {
    type Output = Self;
    fn not(mut self) -> Self::Output {
        for val in self.bits.iter_mut() {
            *val = !*val;
        }
        self
    }
}
#[derive(Copy, Clone, Eq, PartialEq)]
#[repr(transparent)]
pub struct PromRead {
    #[doc(hidden)]
    /// The internal bits
    bits: [u8; 2],
}
unsafe impl ::device_driver::Fieldset for PromRead {
    const METADATA: ::device_driver::FieldsetMetadata = ::device_driver::FieldsetMetadata::new()
        .with_byte_order(::device_driver::ByteOrder::BE);
    const ZERO: Self = Self { bits: [0; 2] };
}
impl PromRead {
    /// `15:0` - Read the `value` field.
    ///
    #[must_use]
    pub fn value(&self) -> u16 {
        let start = 0;
        let end = 15;
        let raw = unsafe {
            ::device_driver::ops::load::<
                u16,
                ::device_driver::ops::BE,
            >(&self.bits, start, end)
        };
        raw
    }
}
impl Default for PromRead {
    fn default() -> Self {
        <Self as ::device_driver::Fieldset>::ZERO
    }
}
impl From<[u8; 2]> for PromRead {
    fn from(bits: [u8; 2]) -> Self {
        Self { bits }
    }
}
impl From<PromRead> for [u8; 2] {
    fn from(val: PromRead) -> Self {
        val.bits
    }
}
impl core::fmt::Debug for PromRead {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> Result<(), core::fmt::Error> {
        let mut d = f.debug_struct("PromRead");
        d.field("value", &self.value());
        d.finish()
    }
}
impl core::ops::BitAnd for PromRead {
    type Output = Self;
    fn bitand(mut self, rhs: Self) -> Self::Output {
        self &= rhs;
        self
    }
}
impl core::ops::BitAndAssign for PromRead {
    fn bitand_assign(&mut self, rhs: Self) {
        for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
            *l &= *r;
        }
    }
}
impl core::ops::BitOr for PromRead {
    type Output = Self;
    fn bitor(mut self, rhs: Self) -> Self::Output {
        self |= rhs;
        self
    }
}
impl core::ops::BitOrAssign for PromRead {
    fn bitor_assign(&mut self, rhs: Self) {
        for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
            *l |= *r;
        }
    }
}
impl core::ops::BitXor for PromRead {
    type Output = Self;
    fn bitxor(mut self, rhs: Self) -> Self::Output {
        self ^= rhs;
        self
    }
}
impl core::ops::BitXorAssign for PromRead {
    fn bitxor_assign(&mut self, rhs: Self) {
        for (l, r) in self.bits.iter_mut().zip(&rhs.bits) {
            *l ^= *r;
        }
    }
}
impl core::ops::Not for PromRead {
    type Output = Self;
    fn not(mut self) -> Self::Output {
        for val in self.bits.iter_mut() {
            *val = !*val;
        }
        self
    }
}
#[repr(u8)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum OverSamplingRatio {
    #[doc(alias = "OSR256")]
    Osr256 = 0,
    #[doc(alias = "OSR512")]
    Osr512 = 1,
    #[doc(alias = "OSR1024")]
    Osr1024 = 2,
    #[doc(alias = "OSR2048")]
    Osr2048 = 3,
    #[doc(alias = "OSR4096")]
    Osr4096 = 4,
    #[doc(alias = "OSR8192")]
    Osr8192 = 5,
}
impl core::convert::TryFrom<u8> for OverSamplingRatio {
    type Error = ::device_driver::ConversionError<u8>;
    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(Self::Osr256),
            1 => Ok(Self::Osr512),
            2 => Ok(Self::Osr1024),
            3 => Ok(Self::Osr2048),
            4 => Ok(Self::Osr4096),
            5 => Ok(Self::Osr8192),
            val => {
                Err(::device_driver::ConversionError {
                    source: val,
                    target: "OverSamplingRatio",
                })
            }
        }
    }
}
impl From<OverSamplingRatio> for u8 {
    fn from(val: OverSamplingRatio) -> Self {
        match val {
            OverSamplingRatio::Osr256 => 0,
            OverSamplingRatio::Osr512 => 1,
            OverSamplingRatio::Osr1024 => 2,
            OverSamplingRatio::Osr2048 => 3,
            OverSamplingRatio::Osr4096 => 4,
            OverSamplingRatio::Osr8192 => 5,
        }
    }
}
#[doc(hidden)]
impl ::device_driver::EnumIndex for OverSamplingRatio {
    #[track_caller]
    fn index(&self) -> i32 {
        let index = u8::from(*self);
        index.try_into().unwrap()
    }
}
#[repr(u8)]
#[derive(Debug, Copy, Clone, Eq, PartialEq, Hash)]
pub enum PromRegion {
    /// CRC-4 in bits 15:12, product type in 11:5, factory settings in 4:0
    Word0 = 0,
    /// C1, pressure sensitivity (SENS_T1)
    C1Sens = 1,
    /// C2, pressure offset (OFF_T1)
    C2Off = 2,
    /// C3, temperature coefficient of pressure sensitivity (TCS)
    C3Tcs = 3,
    /// C4, temperature coefficient of pressure offset (TCO)
    C4Tco = 4,
    /// C5, reference temperature (T_REF), a raw D2 count divided by 256
    C5Tref = 5,
    /// C6, temperature coefficient of the temperature (TEMPSENS)
    C6TempSens = 6,
}
impl core::convert::TryFrom<u8> for PromRegion {
    type Error = ::device_driver::ConversionError<u8>;
    fn try_from(val: u8) -> Result<Self, Self::Error> {
        match val {
            0 => Ok(Self::Word0),
            1 => Ok(Self::C1Sens),
            2 => Ok(Self::C2Off),
            3 => Ok(Self::C3Tcs),
            4 => Ok(Self::C4Tco),
            5 => Ok(Self::C5Tref),
            6 => Ok(Self::C6TempSens),
            val => {
                Err(::device_driver::ConversionError {
                    source: val,
                    target: "PromRegion",
                })
            }
        }
    }
}
impl From<PromRegion> for u8 {
    fn from(val: PromRegion) -> Self {
        match val {
            PromRegion::Word0 => 0,
            PromRegion::C1Sens => 1,
            PromRegion::C2Off => 2,
            PromRegion::C3Tcs => 3,
            PromRegion::C4Tco => 4,
            PromRegion::C5Tref => 5,
            PromRegion::C6TempSens => 6,
        }
    }
}
#[doc(hidden)]
impl ::device_driver::EnumIndex for PromRegion {
    #[track_caller]
    fn index(&self) -> i32 {
        let index = u8::from(*self);
        index.try_into().unwrap()
    }
}
