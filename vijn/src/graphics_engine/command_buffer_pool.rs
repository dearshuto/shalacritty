use ash::*;

use std::collections::HashMap;

pub struct CommandBufferId;

pub struct CommandBufferPool {
    command_buffers: HashMap<CommandBufferId, vk::CommandBuffer>,
}

impl CommandBufferPool {
    pub fn new(device: &ash::Device) -> Self {
        Self {
            command_buffers: Default::default(),
        }
    }

    pub fn request(&mut self) -> vk::CommandBuffer {
        vk::CommandBuffer::null()
    }
}
