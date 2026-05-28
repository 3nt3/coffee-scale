#[allow(unused)]
macro_rules! foreach_peripheral {
    ($($pat:tt => $code:tt;)*) => {
        macro_rules! __foreach_peripheral_inner {
            $(($pat) => $code;)*
            ($_:tt) => {}
        }
        __foreach_peripheral_inner!((pfic,PFIC));
        __foreach_peripheral_inner!((systick,SYSTICK));
        __foreach_peripheral_inner!((flash,FLASH));
        __foreach_peripheral_inner!((exti,EXTI));
        __foreach_peripheral_inner!((rcc,RCC));
        __foreach_peripheral_inner!((dma,DMA1));
        __foreach_peripheral_inner!((afio,AFIO));
        __foreach_peripheral_inner!((gpio,GPIOA));
        __foreach_peripheral_inner!((gpio,GPIOC));
        __foreach_peripheral_inner!((gpio,GPIOD));
        __foreach_peripheral_inner!((timer,TIM1));
        __foreach_peripheral_inner!((timer,TIM2));
        __foreach_peripheral_inner!((usart,USART1));
        __foreach_peripheral_inner!((i2c,I2C1));
        __foreach_peripheral_inner!((spi,SPI1));
        __foreach_peripheral_inner!((adc,ADC1));
        __foreach_peripheral_inner!((extend,OPA));
    };
}#[allow(unused)]
macro_rules! foreach_interrupt {
    ($($pat:tt => $code:tt;)*) => {
        macro_rules! __foreach_interrupt_inner {
            $(($pat) => $code;)*
            ($_:tt) => {}
        }
        __foreach_interrupt_inner!((EXTI,exti,EXTI,EXTI0,EXTI7_0));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH1,DMA1_CHANNEL1));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH2,DMA1_CHANNEL2));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH3,DMA1_CHANNEL3));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH4,DMA1_CHANNEL4));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH5,DMA1_CHANNEL5));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH6,DMA1_CHANNEL6));
        __foreach_interrupt_inner!((DMA1,dma,DMA,CH7,DMA1_CHANNEL7));
        __foreach_interrupt_inner!((TIM1,timer,ADTM,UP,TIM1_UP));
        __foreach_interrupt_inner!((TIM1,timer,ADTM,CC,TIM1_CC));
        __foreach_interrupt_inner!((TIM1,timer,ADTM,COM,TIM1_TRG_COM));
        __foreach_interrupt_inner!((TIM1,timer,ADTM,TRG,TIM1_TRG_COM));
        __foreach_interrupt_inner!((TIM1,timer,ADTM,BRK,TIM1_BRK));
        __foreach_interrupt_inner!((TIM2,timer,GPTM,UP,TIM2));
        __foreach_interrupt_inner!((TIM2,timer,GPTM,CC,TIM2));
        __foreach_interrupt_inner!((TIM2,timer,GPTM,TRG,TIM2));
        __foreach_interrupt_inner!((USART1,usart,USART,GLOBAL,USART1));
        __foreach_interrupt_inner!((I2C1,i2c,I2C,EV,I2C1_EV));
        __foreach_interrupt_inner!((I2C1,i2c,I2C,ER,I2C1_ER));
        __foreach_interrupt_inner!((SPI1,spi,SPI,GLOBAL,SPI1));
        __foreach_interrupt_inner!((ADC1,adc,ADC,GLOBAL,ADC));
    };
}#[allow(unused)]
macro_rules! foreach_pin {
    ($($pat:tt => $code:tt;)*) => {
        macro_rules! __foreach_pin_inner {
            $(($pat) => $code;)*
            ($_:tt) => {}
        }
        __foreach_pin_inner!((PA0,GPIOA,0,0,EXTI0));
        __foreach_pin_inner!((PA1,GPIOA,0,1,EXTI1));
        __foreach_pin_inner!((PA2,GPIOA,0,2,EXTI2));
        __foreach_pin_inner!((PA3,GPIOA,0,3,EXTI3));
        __foreach_pin_inner!((PA4,GPIOA,0,4,EXTI4));
        __foreach_pin_inner!((PA5,GPIOA,0,5,EXTI5));
        __foreach_pin_inner!((PA6,GPIOA,0,6,EXTI6));
        __foreach_pin_inner!((PA7,GPIOA,0,7,EXTI7));
        __foreach_pin_inner!((PC0,GPIOC,2,0,EXTI0));
        __foreach_pin_inner!((PC1,GPIOC,2,1,EXTI1));
        __foreach_pin_inner!((PC2,GPIOC,2,2,EXTI2));
        __foreach_pin_inner!((PC3,GPIOC,2,3,EXTI3));
        __foreach_pin_inner!((PC4,GPIOC,2,4,EXTI4));
        __foreach_pin_inner!((PC5,GPIOC,2,5,EXTI5));
        __foreach_pin_inner!((PC6,GPIOC,2,6,EXTI6));
        __foreach_pin_inner!((PC7,GPIOC,2,7,EXTI7));
        __foreach_pin_inner!((PD0,GPIOD,3,0,EXTI0));
        __foreach_pin_inner!((PD1,GPIOD,3,1,EXTI1));
        __foreach_pin_inner!((PD2,GPIOD,3,2,EXTI2));
        __foreach_pin_inner!((PD3,GPIOD,3,3,EXTI3));
        __foreach_pin_inner!((PD4,GPIOD,3,4,EXTI4));
        __foreach_pin_inner!((PD5,GPIOD,3,5,EXTI5));
        __foreach_pin_inner!((PD6,GPIOD,3,6,EXTI6));
        __foreach_pin_inner!((PD7,GPIOD,3,7,EXTI7));
    };
}