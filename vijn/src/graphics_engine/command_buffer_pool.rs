use ash::*;

use std::collections::HashMap;

pub struct CommandBufferId;

#[derive(Default)]
pub struct CommandBufferPoolBuilder {
    queue_family_count_table: HashMap<u32, usize>,
}

impl CommandBufferPoolBuilder {
    pub fn with_count(mut self, queue_family_index: u32, count: usize) -> Self {
        self.queue_family_count_table
            .insert(queue_family_index, count);
        self
    }

    pub fn build(self, device: &ash::Device) -> CommandBufferPool {
        let command_buffers = Default::default();

        let command_pools = self
            .queue_family_count_table
            .keys()
            .map(|queue_family_index| {
                let create_info = vk::CommandPoolCreateInfo::default()
                    .queue_family_index(*queue_family_index)
                    .flags(vk::CommandPoolCreateFlags::RESET_COMMAND_BUFFER);
                let command_pool =
                    unsafe { device.create_command_pool(&create_info, None) }.unwrap();
                (*queue_family_index, command_pool)
            })
            .collect::<HashMap<u32, vk::CommandPool>>();

        for (queue_family_index, count) in self.queue_family_count_table {
            let command_pool = command_pools.get(&queue_family_index).unwrap();
            let command_buffers = {
                let allocate_info = vk::CommandBufferAllocateInfo::default()
                    .command_pool(*command_pool)
                    .level(vk::CommandBufferLevel::PRIMARY)
                    .command_buffer_count(count as u32);
                unsafe { device.allocate_command_buffers(&allocate_info) }.unwrap()
            };
        }

        CommandBufferPool {
            command_pools,
            command_buffers,
        }
    }
}

pub struct CommandBufferPool {
    command_pools: HashMap<u32, vk::CommandPool>,
    command_buffers: HashMap<CommandBufferId, vk::CommandBuffer>,
}

impl CommandBufferPool {
    pub fn request(&mut self) -> vk::CommandBuffer {
        let command_buffer = self.command_buffers.values().next().unwrap();
        *command_buffer
    }
}
