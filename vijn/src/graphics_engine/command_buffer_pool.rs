use ash::*;

use std::collections::HashMap;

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

    pub fn build(self, device: ash::Device) -> CommandBufferPool {
        let command_pool_table = self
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

        let command_buffer_table = self
            .queue_family_count_table
            .iter()
            .map(|(queue_family_index, count)| {
                let command_pool = command_pool_table.get(&queue_family_index).unwrap();
                let command_buffers = {
                    let allocate_info = vk::CommandBufferAllocateInfo::default()
                        .command_pool(*command_pool)
                        .level(vk::CommandBufferLevel::PRIMARY)
                        .command_buffer_count(*count as u32);
                    unsafe { device.allocate_command_buffers(&allocate_info) }.unwrap()
                };

                (*queue_family_index, command_buffers)
            })
            .collect();

        let in_flight_fences = {
            let info = vk::FenceCreateInfo::default().flags(vk::FenceCreateFlags::SIGNALED);
            (0..1)
                .map(|_| unsafe { device.create_fence(&info, None).unwrap() })
                .collect::<Vec<_>>()
        };

        CommandBufferPool {
            device,
            command_pool_table,
            command_buffer_table,
            in_flight_fences,
        }
    }
}

pub struct CommandBufferPool {
    device: ash::Device,
    command_pool_table: HashMap<u32, vk::CommandPool>,
    command_buffer_table: HashMap<u32, Vec<vk::CommandBuffer>>,
    in_flight_fences: Vec<vk::Fence>,
}

impl CommandBufferPool {
    pub fn request(&mut self) -> (vk::CommandBuffer, vk::Fence) {
        let command_buffer = self
            .command_buffer_table
            .values()
            .next()
            .unwrap()
            .first()
            .unwrap();

        let in_flight_fence = self.in_flight_fences[0];

        // 繰り返し要求した場合は全てのコマンドバッファーを使い尽くしてしまう場合がある
        // フェンスでコマンドバッファーが解放されてることを確認する
        unsafe {
            self.device
                .wait_for_fences(&[in_flight_fence], true, u64::MAX)
                .unwrap()
        };

        unsafe { self.device.reset_fences(&[in_flight_fence]) }.unwrap();

        (*command_buffer, in_flight_fence)
    }
}

impl Drop for CommandBufferPool {
    fn drop(&mut self) {
        for (index, command_buffers) in &self.command_buffer_table {
            let command_pool = self.command_pool_table.get(&index).unwrap();
            unsafe {
                self.device
                    .free_command_buffers(*command_pool, &command_buffers)
            }
        }
    }
}
