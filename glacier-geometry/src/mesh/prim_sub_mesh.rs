
use crate::utils::io::align_writer;
use std::io::{Seek, SeekFrom, Write};
use binrw::{binread, BinResult, BinWrite, BinWriterExt, Endian, FilePtr32};
use crate::cloth::cloth::ClothSimMesh;
use crate::collision::collision::{Collision};
use crate::model::prim_mesh::PrimMesh;
use crate::model::prim_object::{ObjectPropertyFlags, PrimObject};
use crate::render_primitive::{PrimPropertyFlags};
use crate::utils::buffer;
use crate::utils::buffer::{IndexBuffer, VertexBuffers};
use crate::WoaVersion;

#[binread]
#[allow(dead_code)]
#[derive(Debug, PartialEq, Clone)]
pub struct PrimSubMesh
{
    pub num_vertices: u32,
    pub vertices_offset: u32,
    pub num_indices: u32,
    pub num_cracked_indices: u32,
    pub indices_offset: u32,
    pub collision_offset: u32,
    pub cloth_offset : u32,
}


// impl BinWrite for PrimSubMesh {
//     type Args<'a> = (&'a WoaVersion, &'a PrimMesh, &'a PrimPropertyFlags, &'a mut u32);
// 
//     fn write_options<W: Write + Seek>(&self, writer: &mut W, endian: Endian, args: Self::Args<'_>) -> BinResult<()> {
// 
//         let woa_version = args.0;
//         let mesh = args.1;
//         let property_flags = args.2;
// 
//         let mut collision_offset = 0;
//         if property_flags.is_linked_object() {
//             collision_offset = writer.stream_position()? as u32;
//             writer.write_type(&self.collision, endian)?;
//             align_writer(writer, 16)?;
//         }
// 
//         let index_offset = writer.stream_position()? as u32;
//         for index in self.indices.iter() {
//             writer.write_type(index, endian)?;
//         }
//         align_writer(writer, 16)?;
// 
//         let vertex_offset = writer.stream_position()? as u32;
//         VertexBuffers::write_options(&self.buffers, writer, endian, ())?;
//         align_writer(writer, 16)?;
// 
//         if !property_flags.is_linked_object() && !property_flags.is_weighted_object() {
//             collision_offset = writer.stream_position()? as u32;
//             writer.write_type(&self.collision, endian)?;
//             align_writer(writer, 16)?;
//         }
// 
//         let cloth_offset = writer.stream_position()? as u32;
//         if let Some(cloth_data) = &self.cloth_data{
//             writer.write_type(cloth_data, endian)?;
//             align_writer(writer, 16)?;
//         }
// 
//         if property_flags.is_weighted_object() {
//             collision_offset = writer.stream_position()? as u32;
//             writer.write_type(&self.collision, endian)?;
//             align_writer(writer, 16)?;
//         }
// 
//         let header_offset = writer.stream_position()? as u32;
//         PrimObject::write_options(&self.prim_object, writer, endian, (mesh.calc_bb(),))?;
//         writer.write_type(&self.num_vertices, endian)?;
//         writer.write_type(&vertex_offset, endian)?;
//         writer.write_type(&(self.indices.len() as u32), endian)?;
//         writer.write_type(&0u32, endian)?; //todo: figure out when this should be more
//         writer.write_type(&index_offset, endian)?;
// 
//         writer.write_type(&collision_offset, endian)?;
// 
//         writer.write_type(&(if self.cloth_data.is_some() {cloth_offset} else {0}), endian)?; //cloth
// 
//         let num_uv_channels = self.num_uv_channels - if matches!(woa_version, WoaVersion::HM2016) && property_flags.is_weighted_object() {1} else {0};
// 
//         writer.write_type(&(num_uv_channels as u32), endian)?;
//         align_writer(writer, 16)?;
// 
//         *args.3 = writer.stream_position()? as u32;
// 
//         writer.write_type(&header_offset, endian)?;
//         align_writer(writer, 16)?;
//         // writer.write_type(&0u32, endian)?; //todo: change this to use align_writer
//         // writer.write_type(&0u64, endian)?;
// 
//         Ok(())
//     }
// }
