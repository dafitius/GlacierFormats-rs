use std::io::SeekFrom;
use binrw::{binread, BinRead, BinWrite};
use bitfield_struct::bitfield;

#[repr(u16)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[derive(BinRead, BinWrite)]
#[brw(little, repr = u16)]
pub enum OMMFormat {
    Oc1TwoState = 1, //one bit per microtriangle
    Oc1FourState = 2, //two bits per microtriangle
}

#[binread]
#[derive(Debug, PartialEq, Clone, BinWrite)]
pub struct OMMDescriptor {
    pub data_offset: u32,
    pub subdivision_level: u16,
    pub format: OMMFormat,
}

#[binread]
#[derive(Debug, PartialEq, Clone, BinWrite)]
pub struct OMMHistogramBucket {
    pub count: u32,
    pub subdivision_level: u16,
    pub format: OMMFormat,
}

#[allow(redundant_semicolons)]
#[bitfield(u32)]
#[derive(Eq, Hash, PartialEq)]
#[derive(BinRead, BinWrite)]
pub struct OMMBakeFlags
{
    pub enable_internal_threads: bool,
    pub disable_special_indices: bool,
    pub force32bit_indices: bool,
    pub disable_duplicate_detection: bool,
    pub enable_near_duplicate_detection: bool,
    pub enable_validation: bool,
    #[bits(26)]
    __: usize,
}

#[binread]
#[allow(dead_code, unused_variables)]
#[derive(Debug, PartialEq, Clone)]
pub struct OpacityMicroMap {
    data_ptr: u32,
    data_size: u32,

    descriptor_ptr: u32,
    descriptor_count: u32,

    histogram_ptr: u32,
    histogram_count: u32,

    indices_ptr: u32,
    num_indices: u32,

    pub bake_flags: OMMBakeFlags,

    #[br(seek_before(SeekFrom::Start(data_ptr as u64)))]
    #[br(restore_position)]
    #[br(count=data_size)]
    pub data: Vec<u8>,

    #[br(seek_before(SeekFrom::Start(descriptor_ptr as u64)))]
    #[br(restore_position)]
    #[br(count=descriptor_count)]
    pub descriptors: Vec<OMMDescriptor>,

    #[br(seek_before(SeekFrom::Start(histogram_ptr as u64)))]
    #[br(restore_position)]
    #[br(count=histogram_count)]
    pub histogram: Vec<OMMHistogramBucket>,

    #[br(seek_before(SeekFrom::Start(indices_ptr as u64)))]
    #[br(restore_position)]
    #[br(if(bake_flags.force32bit_indices()))]
    #[br(count=num_indices/4)]
    indices_u32: Vec<u32>,

    #[br(seek_before(SeekFrom::Start(indices_ptr as u64)))]
    #[br(restore_position)]
    #[br(if(!bake_flags.force32bit_indices()))]
    #[br(count=num_indices/2)]
    indices_u16: Vec<u16>,
}

impl OpacityMicroMap {
    pub fn indices(&self) -> Vec<u32>{
        if self.bake_flags.force32bit_indices(){
            self.indices_u32.clone()
        } else{
            self.indices_u16.iter().map(|idx| *idx as u32).collect()
        }
    }
}